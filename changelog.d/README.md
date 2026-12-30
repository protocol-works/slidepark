# Changesets (`changelog.d/`)

Each pull request with user-visible changes adds **one** Markdown file in this directory instead of
editing a single shared `CHANGELOG.md`, avoiding merge conflicts across concurrent PRs.

## Naming

Use a short, unique, lowercase filename matching the PR topic:

```text
changelog.d/<short-slug>.md
```

For example: `changelog.d/first-loop-visual-fidelity.md`.

## Format

Keep each changeset concise — one heading and bullet list summarizing the user-visible changes,
affected areas, and key metrics if applicable.
