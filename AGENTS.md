# Instructions for coding agents

Stoicheia is a document, in `content/`,
and the Rust program, in `source/`, that produces it.
Nix, through devenv, declares its development shell and its hosts.
A Rust toolchain, in `toolchain/`, builds and checks it
with the tools of that shell.
This file holds what an agent cannot learn from the repository,
whose documentation starts in
[`documentation/README.md`](documentation/README.md).
The repository is the source of truth:
read it before you propose a change,
and do not rely on an earlier conversation.

## Verify a change

- A change is done when `check` passes:
  it runs every check, the formatters included.
- For a new check, show that it fails when it must.
- Verify a change the way it is used.
  A terminal gets the development shell through direnv:
  test a change to that shell through direnv,
  from a subdirectory and after a branch switch.
  `devenv shell` alone is not enough.
- In a report, tell what you measured,
  what you read in the repository and what you did not verify.

## Scope of a change

- A change is complete:
  it includes what it makes false elsewhere,
  such as a comment, a page of `documentation/` or a sibling file.
- Refactor what exists before you add to it.
- Do not add or remove a tool, a check, a dependency, a document
  or a feature unless the request asks for it.
  Propose it in one line, with its reason.
- Stop when the request is met and the checks pass:
  list what is done and what remains, and polish no further.

## Conventions

- Code, comments, commit messages and documents are in English,
  whatever the language of the conversation.
- A name uses the official term of the tool,
  one name for one concept, and no abbreviation of your own.
- Before you apply or propose a practice,
  look for the standard or the convention that governs it:
  an RFC, a W3C or ISO standard,
  or the guide of the tool or of a reference project.
  Follow it, or say why not.
- Beside each choice that is not obvious,
  a comment cites its reference:
  official documentation, a standard or a reference repository.
- A file follows the outline of its siblings:
  read them before you write.
- Documents follow
  [`documentation/reference/writing-style.md`](documentation/reference/writing-style.md).
  Its rules on line breaks apply to every Markdown file,
  this one included.
- [`documentation/decisions/`](documentation/decisions)
  records the architectural decisions.
  Do not reopen one without a new fact.

## Git

- Commits follow
  [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/),
  with a body wrapped at 72 characters and the trailer
  [`Assisted-by: <assistant>:<model identifier>`](https://docs.kernel.org/7.2/process/coding-assistants.html).
- A branch is named `<type>/<description-in-kebab-case>`:
  the type of its commits, then an imperative phrase in English.
- One branch serves one goal and becomes one pull request.
  Never stack a branch on another one.
- `main` takes a pull request by rebase:
  every commit of the branch lands on it.
  Leave no fix-up commit.
- Push the branch and give its link.
  Open the pull request only when asked.
- The Git hooks of the development shell check each commit,
  its message and each push.
  Do not skip them with `--no-verify`.

## In a sandbox

- A sandbox may refuse the archives of the inputs of devenv.
  Do not edit `devenv.lock`.
  Fetch each input with Git at its locked revision,
  extract it with `git archive`,
  add the tree with `nix store add --name source`,
  and compare its hash with `narHash` in `devenv.lock`.
- Where direnv is missing,
  take direnv from the Nixpkgs of `devenv.lock`,
  give it a home directory of its own,
  and run `direnv exec . <command>`.
- A sandbox may refuse an action on the remote,
  such as the deletion of a branch.
  Say so, and give the exact command to the maintainer.

## Sessions and subagents

- One session serves one goal.
  Say when a new session would serve better:
  the goal changes, a pull request is merged,
  or two corrections of the same thing have failed.
- Point to a file instead of pasting what the repository holds.
- One agent is the default:
  a subagent costs tokens and gives no better answer.
- Use a subagent for a wide search or a long output
  that would fill the context,
  for independent pieces that run in parallel,
  or for a review by a context that has not seen the work.
- Split work by what can be isolated, never by role:
  a planner, an implementer and a tester
  lose context at each handoff.
- A subagent sees nothing of the conversation:
  put what it needs in its task,
  and ask for a short summary back.
- A reviewer gets read-only tools, explicit criteria,
  the full `check` and a negative test.
- Give a simple job to a smaller model.

## This file

- Keep it short.
  Add a line when an agent makes the same mistake twice,
  and remove a line that a hook or a check now enforces.
- It holds nothing about a person:
  personal preferences belong in the configuration of each tool.

## References

- [AGENTS.md](https://agents.md/)
- [Writing an effective AGENTS.md](https://aaif.io/blog/writing-an-effective-agents-md)
- [Best practices for Claude Code](https://code.claude.com/docs/en/best-practices)
- [Codex best practices](https://learn.chatgpt.com/guides/best-practices)
- [Building multi-agent systems: when and how to use them](https://claude.com/resources/articles/building-multi-agent-systems-when-and-how-to-use-them)
