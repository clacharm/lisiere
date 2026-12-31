# Taking part in Lisière

*[Version française](CONTRIBUTING_fr.md)*

Thank you for your interest! Report an idea or a mistake in the [issues](https://github.com/clacharm/lisiere/issues), in English or in French. Before a large change, open an issue to talk about it.

## The most important rule: original content

Do not offer anything that comes from a published game: no text of rules, no table, no unit values, no map, no scenario, no drawing, even redrawn. Drawing on history and its sources is welcome.

Your contributions are published under [GPL-3.0-or-later](LICENSE). For a picture, a font or a sound, give the author and the licence.

## Offering a change

The `main` branch is protected: everything goes through a pull request.

1. Fork the repository and create a branch.
2. Make one change at a time, with its tests.
3. Run all the checks (below).
4. Add a line to [CHANGELOG.md](CHANGELOG.md), and to [CHANGELOG_fr.md](CHANGELOG_fr.md), if the change can be seen while playing.
5. Open the pull request towards `main`. It is merged when the CI is green and the review is done.

If you write only one of the two languages, say so in the pull request: the other can be added during the review.

## A map or a scenario

You do not need to know how to program. Copy a file of `data/maps` or `data/scenarios`, change it, then:

```bash
cargo run -p lisiere-tool -- verifier
cargo run -j 4 -- name_of_the_scenario
```

The game speaks French and English. In `data/`, every text shown to the player has two lines, `name.fr` then `name.en`: a test refuses a text of the game without its English. The texts of the window are in `crates/game/src/texts.rs`, both languages side by side, and the rules in `docs/RULES.md` and `docs/RULES_fr.md`, which keep the same parts.

## Code

To install once, on top of what the [README](README.md) asks for:

```bash
cargo install --locked cargo-deny cargo-llvm-cov
uvx pre-commit install
```

All the checks, the same as in the CI:

```bash
scripts/ci.sh
```

- The rules go in `crates/rules`, which never depends on the display.
- Maps, units and scenarios go in `data/`, never in the code.
- Code, comments and commits in English. Interface in both languages.
- Documents in English by default; the French version is next to them, with `_fr` at the end of its name. Change both together.
- Commits in the [Conventional Commits](https://www.conventionalcommits.org/en/) format: `feat: …`, `fix: …`, `docs: …`.
- At least 70% of the lines of `rules` and `tool` are covered by tests.

## A security flaw

Do not describe it in a public issue. Use [private reporting](https://github.com/clacharm/lisiere/security/advisories/new).
