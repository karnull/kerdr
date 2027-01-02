# Contributing to kerdr

kerdr is a playground for ideas that make herdr nicer to live in. If you have
one, build it. Be as creative as you like: new features, odd interactions,
things herdr would never take. Pull requests are welcome from anyone, written
by hand or by an agent.



## What gets merged

Changes that make kerdr meaningfully better to use: something that saves time,
removes friction, fixes a real problem or opens up a new way of working.

Gimmicks are fine too. Build them, share them, have fun with them. They just
may not be merged. If one is not, that is no judgement on the work; keep it in
your own fork and maintain it there.



## Changes to the base template

kerdr is generated from a Copier template, and some of its files belong to that
template rather than to kerdr: the Makefile, Dockerfile, dev container, release
set-up and CI workflows. Changes made to those here are overwritten on the next
`copier update`, so take them to the template instead:

* the Rust project base, from [karshosphere/template-rs](https://github.com/karshosphere/template-rs)
* the CI workflows under `.github/`, from [karshosphere/template-github-ci](https://github.com/karshosphere/template-github-ci)

Open a pull request there, or an issue if you would rather describe the change
than make it.



## Issues

Open an issue for a bug, an idea or a question, or to float a change before
building it. An issue is never required, though: a pull request can go straight
in, and a draft one works just as well for talking an idea through.



## Opening a pull request

A few things keep kerdr easy to work on:

* **One thing per pull request.** Unrelated changes go in separate ones.
* **Conventional commits.** CI releases from the commit messages, so the type
  sets the version: `feat:` bumps the minor version and `fix:`, `chore:` or
  `docs:` the patch. Mark a change that makes existing users change something
  with `!`, as in `feat!:`, and say in the body what they need to do.
* **Keep herdr's habits reachable.** kerdr reads herdr's configuration,
  sessions and plugins. If you change a default or a key binding, add a setting
  that brings herdr's behaviour back, and list it in the README.
* **Stay close to upstream.** herdr is synced into kerdr regularly. Small,
  separate changes keep each sync a short rebase; reformatting or restructuring
  code herdr owns makes every sync harder.
* **Run the tests.** `make test` runs clippy with warnings as errors, then the
  test suite.



## Questions

Open an issue and ask there.
