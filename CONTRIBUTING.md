# Taking part in Thula

Thank you for being here. One person makes Thula, in their free time, and wants it to stay simple: it does the essential, and tries to do it well. This page is so that nobody works for nothing.

## Something does not work

[Tell us](https://github.com/toorop/thula/issues/new?template=bug.yml). A good description helps as much as code. The [troubleshooting pages](https://thula.dppst.com/docs/troubleshooting/) may already have the answer.

For a security problem, write to [contact@dppst.com](mailto:contact@dppst.com) instead, so that it is not public before it is corrected.

## You have a correction

A bug, a typo, an unclear page: open a pull request. Small ones, about one thing, are read first. Say how you have tried it, and on which system.

## You have an idea

**Ask before you write any code**: [open an issue](https://github.com/toorop/thula/issues/new?template=idea.yml), and wait for a yes.

The answer will often be no, even to a good idea. Each feature has to be kept working on three systems, explained, and understood by somebody who has never dictated. A pull request that adds a feature nobody has agreed on will be closed, whatever its quality, and that would be a waste of your time.

What will not be added: meetings, notes, screenshots, an assistant that answers, accounts, statistics on what people do.

If you need one of these, the code is yours to change: the licence is there for that.

## Before you send code

- `cargo test` passes, and `cargo clippy` has nothing to say.
- What changes for the user is in the documentation, in `site/`, and in `CHANGELOG.md`.
- You understand and have tried what you send, whether you wrote it alone or with an AI.
- It goes under the licence of Thula, the [GPL v3](LICENSE).

An answer can take some time.
