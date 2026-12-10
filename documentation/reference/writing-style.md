# Writing style

This page states the rules for every page in `documentation/`.
The line-break rules apply to every Markdown file in the repository.
`check format` verifies the rules that a tool can verify,
and `fix format` fixes those that a tool can fix.

## Requirement levels

The key words "MUST", "MUST NOT", "REQUIRED", "SHALL", "SHALL NOT",
"SHOULD", "SHOULD NOT", "RECOMMENDED", "NOT RECOMMENDED", "MAY",
and "OPTIONAL" in this documentation
are to be interpreted as described in BCP 14 [RFC2119] [RFC8174]
when, and only when, they appear in all capitals, as shown here.

## Documents

- The root `README.md` MUST remain the showcase of the project.
  Development documentation starts in `documentation/README.md`.
- Every other page, except a `README.md` landing page,
  MUST belong to exactly one Diátaxis type
  or one kind of project record.
- A new kind of project record MUST come with a decision
  that sets its directory and its template.

## What to document

- Documentation MUST state only what code cannot:
  the reasons for a decision, the steps before Nix exists on a host,
  and the commands that start the work.
- A fact that changes with a release,
  such as a version or a branch name,
  MUST live in code or in its comments, not in documentation.
- A page MUST link to code and to official documentation
  instead of copying them.

## Register per page type

| Page type | Voice | Pattern |
| --- | --- | --- |
| Landing page (`README.md`) | Neutral, present tense | Short orientation, then links. |
| How-to guide | Imperative, second person | "To do X, run Y." "If X, do Y." |
| Reference | Neutral description, present tense | "X is Y." No instructions, no opinions. |
| Decision | Third person, present tense | Context, drivers, options, then "Chosen option: X, because Y." |

## How-to guides

- A how-to guide MUST serve one goal, which its title states.
- Its sections MUST appear in this order,
  and a section that does not apply MUST be left out:
  Prerequisites, Steps, Verification, Undo, References.

## Decisions

- A decision MUST record one architectural decision:
  a choice that shapes the structure or a quality of the system
  and that is costly to reverse.
- Decisions MUST use the [MADR] template, with its Decision Drivers,
  in `documentation/decisions/NNNN-title.md`.
- Its title, context, drivers, options, consequences
  and conditions to revisit
  MUST hold for the life of the decision:
  no version, branch, release or current state of a tool.
- Its reasons MUST be decision drivers,
  such as reproducibility, portability or upkeep.
- Its options MUST be alternatives at the same level of abstraction.
  An option MAY name a tool when the tool is the choice.
- Its consequences MUST state what the decision enables or costs
  over time: coupling, dependencies, reversibility or upkeep.
- The operational rules that follow from a decision,
  such as options, branches or commands,
  MUST live in code, in its comments, or in a reference page.
- Once published, a decision MUST change only in its status.
  A new decision supersedes it (`status: superseded by ADR-NNNN`).

## Sentences

- Pages MUST use the active voice and the present tense.
- A condition MUST precede the instruction it applies to.
- Headings MUST use sentence case.
- Sequences MUST use numbered lists; other lists MUST use bullets.
- Normative statements MUST use the BCP 14 key words.
- Fixed text from a standard or a template,
  such as the BCP 14 boilerplate and the MADR section names,
  is exempt from these rules.

## Terms, claims and links

- A term that the [glossary](glossary.md) defines
  MUST keep that definition.
  A concept MUST NOT have two names.
- Every statement about an external tool
  MUST link to a primary source.
- A link to external documentation MUST point to its stable
  or latest edition,
  unless the statement holds only for some versions.
- An unverified statement MUST start with "Unverified:".
- Commands MUST use long option names when the tool provides them.
- A code block MUST parse in the language that its fence names.
- Dates MUST use ISO 8601 (`YYYY-MM-DD`).
- Links MUST have descriptive text.
  Bare URLs MUST NOT appear outside code blocks.

## Line breaks

Markdown sources follow [Semantic Line Breaks][SemBr],
with a ceiling of 72 characters,
the line width of plain-text RFCs [RFC7994].
The ceiling keeps sources readable on narrow screens,
such as a phone.

- Each sentence MUST start on a new line.
- A line MUST NOT exceed 72 characters.
- A break inside a sentence MUST fall at a clause or phrase boundary.
- Tables, code blocks and lines where no space follows column 72,
  such as a long URL, are exempt.

## Formatting

- Every file MUST keep the format that `treefmt` gives it.

## References

- [RFC 2119][RFC2119]
- [RFC 7994][RFC7994]
- [RFC 8174][RFC8174]
- [Semantic Line Breaks][SemBr]
- [Diátaxis](https://diataxis.fr/)
- [Architectural decision records](https://adr.github.io/)
- [MADR][MADR]
- [Google developer documentation style guide](https://developers.google.com/style)

[MADR]: https://adr.github.io/madr/
[RFC2119]: https://www.rfc-editor.org/rfc/rfc2119
[RFC7994]: https://www.rfc-editor.org/rfc/rfc7994
[RFC8174]: https://www.rfc-editor.org/rfc/rfc8174
[SemBr]: https://sembr.org/
