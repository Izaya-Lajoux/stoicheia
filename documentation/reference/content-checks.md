# Checks of the content

This page lists what the program checks on the content of the document,
in [`content/`](../../content),
and traces each check of the program
that produced the document before this one:
its Python scripts `verifier-readme.py`, `produire-readme.py`
and `eprouver-les-controles.py`.
Each check is ported, replaced or not yet ported, with its reason.

## Commands

Run these commands in the repository root.

| Command | Effect |
| --- | --- |
| `cargo run --bin stoicheia -- inspect` | Prints the counts of the content, then one line per finding, `file:line: message`. Exit code 1 when it finds one. |
| `cargo run --bin stoicheia -- inventory` | Prints each title, term, row, sentence, formula, figure and computed block of the content, one per line. |
| `cargo run --bin stoicheia -- compare FILE` | Prints each item that the content lost or gained since the inventory that `FILE` records. Exit code 1 when the content differs. |
| `cargo run --bin stoicheia -- produce` | Writes the document in Markdown on the standard output. Exit code 1, with nothing written, when the content names what the program cannot give, such as a measure: one line per reason on the standard error. |

Exit code 2 means that the content or the record cannot be read:
the message names the file and the line.
The place of a finding follows the
[GNU Coding Standards](https://www.gnu.org/prep/standards/html_node/Errors.html).

`check` runs both checks through the integration tests
of the
[command-line configurator](../../source/configurators/command-line/tests/content/main.rs):
`inspect` finds nothing,
and `compare` finds the content equal to the
[recorded inventory](../../source/configurators/command-line/tests/content/recorded.inventory).
A change of the content records the inventory again,
so the diff of that file shows each term, row or sentence
that the change lost, whatever its reason.

## Fidelity of the Markdown edition

The Markdown follows CommonMark,
with the tables and the formulas of GitHub Flavored Markdown.
A figure is not drawn:
the edition gives its caption, then each text and number of its data.
A test of the
[Markdown writer](../../source/edition/driven-adapters/for-writing-edition/markdown/src/tests.rs)
reads the Markdown back with pulldown-cmark,
and finds the words of the document,
nothing lost,
and nothing added but the numbers of the chapters and the sections.

## Rules of the text

The rules live in
[`domain/rules.rs`](../../source/edition/application/src/domain/rules.rs)
of the application, with their lists.
They read the words of each text,
the captions and the texts of the figures included,
without its code, formulas, cross-references, links and measures.
The names of a tree count as code.
A finding in the data of a figure names its file, at line 0.

| Check | Before | Now |
| --- | --- | --- |
| Duplicate section | Identifiers of the Markdown file | Ported: the second section is the finding. |
| Cross-reference to no section | Links of the Markdown file, and `KeyError` in `produire-readme.py` | Ported, navigation included. |
| Excluded vocabulary | List `EXCL`, letters around the word | Ported with the same list. A word ends where a character of a word ends, as `\w` reads it. |
| Abbreviations | List `ABBR`, one title exempted by its text | Ported with the same list. The exemption covers the column of the titles of the references, as for capitals. |
| Capitals outside the closed list | List `CAPS`, the column of titles of the references exempted | Ported with the same list and exemption. |
| Marks of origin | `(T)`, `(M)`, `(C)`, `(T*)` | Ported. |
| Address to the reader | `tu`, `ton`, `ta`, `tes`, `toi` | Ported. |
| Terms set aside | List `ECARTES`, outside the table of terms, the discussed terms and the quotations « … » | Ported with the same list and exceptions. |
| Reference never cited | First cell of each row of `normes` and `sources` | Ported; the finding is at the row. |
| Year without reference | A year outside a citation, a date or a cell of its own | Ported with the same exceptions. |
| Block of code | Fence of three backticks in the Markdown file | Replaced: the reader refuses a fenced line, since the model has no block of code. |
| Row with a wrong number of cells | `produire-readme.py` and the Markdown file | Replaced: the reader refuses the row, with its line. |
| Counts | `comptes` of `verifier-readme.py` | Replaced: the counts of `inspect`. |
| Figure never called | `produire-pdf.py` stops on it | Ported: a figure is called by `@figure`, or drawn by the computed block that needs it. |
| Call of a missing figure | The production stops | Ported as a finding at the call. |
| Link to a missing decision | `assert` in `decisions.py` | Ported: the finding is at the rubric that names it. A decision without its default choice is a finding too. |
| Block to compute that no edition knows | `GENERES` of `decisions.py` | Ported. |
| Measures | `mesures.json`, written by the checks and read back by the next production | Replaced: the application computes the counts of the cover and the readings of the map of the decisions; a measure that it neither computes nor lists as given by an edition is a finding. |
| The map of the decisions holds together | Three readings written by `decisions.py` | Replaced: the readings are in the content, with their values as measures, and a finding says when the decisions no longer form one strongly connected graph. |
| Loss of content | None | New: the inventory and `compare`. |

## Not yet ported

| Check | Before | Reason |
| --- | --- | --- |
| Formulas | KaTeX and the LaTeX chain | Belongs to the edition that renders them, in PDF. |
| Rows of the figures | Rows of the tables that render a figure | Belongs to the edition that renders them: the reader keeps the data of a figure as texts and numbers. |
| Results of the checks, in the chapter of the audit | `mesures.json` | The measures `R_…` and `P_…` describe the checks of the former chain; the chapter of the audit names them until it describes the checks of this program. |
| Checks of the printable file | `verifier-pdf.py` | No PDF edition exists yet. |

## References

- [GNU Coding Standards: formatting error messages](https://www.gnu.org/prep/standards/html_node/Errors.html)
- [CommonMark: fenced code blocks](https://spec.commonmark.org/0.31.2/#fenced-code-blocks)
- [BCP 14](https://www.rfc-editor.org/info/bcp14)
