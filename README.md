# kerdr

A fork of [herdr](https://github.com/herdrdev/herdr), the terminal workspace
manager for AI coding agents, with changes that go further than a plugin can.

[![Copier](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/copier-org/copier/master/img/badge/badge-grayscale-inverted-border-orange.json)](https://github.com/karshosphere/template-rs)

kerdr keeps everything herdr does: terminals run in a background server and
survive a detach, every pane is marked working, blocked or idle, and agents
drive it through the CLI and socket API. It reads the same configuration,
plugins and session state as herdr, so the
[herdr docs](https://herdr.dev/docs/) apply unless something below says
otherwise.

kerdr is also open to everyone. herdr takes pull requests only from its
maintainers and an approved list; kerdr welcomes them from anyone, written by
hand or by an agent. See [Contributing](#contributing).

## What kerdr adds

kerdr is herdr with the habits of tmux built in, and a few defaults changed
for people who live in it all day. Wherever a herdr default changed, a setting
puts it back.

### Everything is numbered, as in tmux

* **Tabs are drawn as tmux draws windows**: a number box beside a name box,
  the number a shade darker than the tab, with the focused tab always standing
  out. An unnamed tab shows just its number, so more of them fit.
  Numbers follow the tabs' order, so closing one moves the later ones up.
* **Workspaces are numbered** in the sidebar, each row starting with the
  position its number key goes to.
* **Agents are numbered** too, with the number `focus_agent` jumps to, counted
  across every machine in sidebar order. With a dozen agents running, the
  number in front of one is how you get to it.
* **`prefix+q` shows pane numbers**, drawn large in the middle of each pane as
  tmux's `display-panes` does. Press a number to focus that pane; any other
  key, or two seconds, puts them away. Detach moves to `prefix+d`, as in tmux.

The keys that jump to a workspace or an agent by number are unbound by default,
as in herdr, so bind them to use the numbers:

```toml
[keys]
switch_workspace = "prefix+shift+1..9"
focus_agent = "prefix+alt+1..9"
```

The numbering came from the herdr-index plugin and is now part of kerdr, so
there is no plugin to install.

### The prompt stays on the top line

Shell panes keep the prompt on the top line, with each command's output below
it, newest first. Each command sits under a line with the time it finished,
green if it worked and red if it failed, so a long session reads like a log
rather than a scrollback. Full-screen programs, pagers and shells without
prompt marks are drawn as an ordinary terminal.

### Fewer questions in the way

* **New tabs open straight away**, showing only their number, rather than
  asking for a name first. Rename one later and the name appears beside the
  number.
* **Rename boxes start empty**, with the current name as a hint, so a new name
  can be typed without clearing the old one first. Enter on an empty box keeps
  the name.

### Turning it back

| To get herdr's behaviour back             | Set                                    |
| ----------------------------------------- | -------------------------------------- |
| Detach on `prefix+q`                      | `keys.detach = "prefix+q"`, and give `keys.display_panes` another key |
| A name prompt for every new tab           | `ui.prompt_new_tab_name = true`        |
| Rename boxes filled with the current name | `ui.rename_starts_empty = false`       |
| An ordinary terminal in shell panes       | `terminal.pinned_prompt = false`       |
| No numbers in the sidebar                 | a `ui.sidebar.spaces.rows` or `ui.sidebar.agents.rows` layout without the `number` or `index` token |

The tab number box has no setting to turn it off; `theme.custom.tab_number`
and `tab_number_inactive` change its shades.

[DIFFERENCES.md](DIFFERENCES.md) has the details: the new settings and sidebar
tokens, how the pinned prompt treats each shell, and the differences in
building, releasing and remote hosts.



## Setup

### Requirements

* Rust, the version pinned in `rust-toolchain.toml`
* Zig 0.16.0, which builds the vendored libghostty-vt
* A C compiler, `make` and `cargo-nextest`

The dev container (`Dockerfile`) has all of these.

### Build

```bash
$ make build
```

### Run

```bash
$ ./target/debug/kerdr
```

`ctrl+b d` detaches and `kerdr` reattaches. Configuration lives in
`~/.config/herdr/`, shared with herdr.



## Testing

```bash
$ make test             # clippy with warnings as errors, then the tests
$ make format-dry-run   # list files that need formatting
$ make format           # format in place
```



## Release

`make release` builds a binary for each release target (Linux x64 and arm64,
macOS Intel and Apple silicon) into `dist/`, static on Linux. CI works out the
version from the commit messages and publishes a GitHub release on each merge
to `master`. Versions carry on from herdr 0.9.5, the release kerdr was forked
from, and then move on with kerdr's own changes, so they do not track herdr's.
The macOS targets are built natively on a macOS runner.



## Upstream

herdr is synced into this fork regularly. Changes here are kept small and
separate so each sync stays a short rebase.



## Copier Update

```bash
$ copier update --defaults --answers-file .copier-rs-answers.yml
```

`--defaults` reuses the earlier answers and asks only new questions.



## Differences from herdr

Beyond the features above, kerdr differs from herdr in how it is installed and
kept up to date:

* The command is `kerdr`. It shares configuration, sessions and plugins with
  herdr, so `~/.config/herdr/` and the `HERDR_*` variables still apply. Log
  filters name the new crate: `HERDR_LOG=kerdr=debug`.
* `kerdr update` is turned off, as herdr's update channel would install
  upstream herdr in its place. Build from source, or take a release from this
  repository.
* `kerdr --remote` and `kerdr machine add` look for `kerdr` on the remote
  host and never download herdr there.
* Windows is not built or released, and Windows remote hosts are refused.
* Pull requests are welcome from anyone, where herdr takes them only from its
  maintainers and an approved list.

See [DIFFERENCES.md](DIFFERENCES.md) for the full list.



## Contributing

kerdr is a community project. Pull requests are welcome from anyone, written by
hand or by an agent, and creative ideas are encouraged: meaningful changes get
merged, and gimmicks are welcome too, though they may live on in your own fork.
Changes to the files that come from the Copier templates go to the templates
instead. [CONTRIBUTING.md](CONTRIBUTING.md) has the details.



## Licence

Apache 2.0, as herdr is. See [LICENSE](LICENSE).
