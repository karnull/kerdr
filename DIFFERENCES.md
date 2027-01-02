# How kerdr differs from herdr

kerdr reads herdr's configuration, sessions and plugins, so the
[herdr docs](https://herdr.dev/docs/) apply to it. This page lists where kerdr
behaves differently, for anyone coming from herdr or following its docs. The
[README](README.md) gives the overview.



## Changed defaults

An existing herdr configuration keeps working, but these defaults differ. Set
the value in the last column to get herdr's behaviour back.

| Setting                  | herdr      | kerdr      | herdr's behaviour back                  |
| ------------------------ | ---------- | ---------- | --------------------------------------- |
| `keys.detach`            | `prefix+q` | `prefix+d` | `keys.detach = "prefix+q"`              |
| `keys.display_panes`     | none       | `prefix+q` | give it another key                     |
| `ui.prompt_new_tab_name` | `true`     | `false`    | `ui.prompt_new_tab_name = true`         |
| `ui.rename_starts_empty` | none       | `true`     | `ui.rename_starts_empty = false`        |
| `terminal.pinned_prompt` | none       | `true`     | `terminal.pinned_prompt = false`        |

The tab number box and the sidebar numbers are new rather than changed
defaults. The tab number box cannot be turned off; the sidebar numbers can be
left out with a custom layout (see below).

The first-run welcome screen is titled kerdr.



## Numbering

### Tabs

Each tab is a number box beside a name box, as tmux draws windows. The number
box is a shade darker than the tab wherever the theme's colours allow it, and
the focused tab's box always stands out. An unnamed tab shows only its number.
The number is the tab's position in its workspace, so it changes as tabs close
or move. Tab IDs such as `w1:t3`, and `number` in the API, stay fixed.

Two theme keys set the shades of the number box:

```toml
[theme.custom]
tab_number = "#3b4252"           # background of the focused tab's number
tab_number_inactive = "#2e3440"  # background of every other tab's number
```

### Workspaces and agents

Each workspace row in the sidebar starts with its position, the number
`keys.switch_workspace` goes to. Each agent row starts with the number
`keys.focus_agent` uses for it, counted across machines in sidebar order. Both
bindings are unset by default; for example:

```toml
[keys]
switch_workspace = "prefix+shift+1..9"
focus_agent = "prefix+alt+1..9"
```

The numbers are sidebar tokens, `number` for spaces and `index` for agents, so
a custom layout in `ui.sidebar.spaces.rows` or `ui.sidebar.agents.rows` can
place them elsewhere or leave them out.

### Panes

`prefix+q` (`keys.display_panes`) draws each pane's number large in its
middle, as tmux's `display-panes` does. Pressing a number focuses that pane;
any other key, or two seconds, puts the numbers away.

This numbering is the herdr-index plugin built into kerdr, so the plugin is not
needed. It writes its numbers into the names themselves, so with both running
every number shows twice. Remove it with
`kerdr plugin unlink karnull.herdr-index`, then rename anything that still
starts with a number, as the names it changed stay changed.



## Pinned prompt

With `terminal.pinned_prompt` on, shell panes keep the prompt on the top line
and each command's output appears under it, newest first. Older output moves
down, and scrolling reaches all of it.

* Each command's output sits under a blank line and a header with the time it
  finished, green if it worked and red if it failed, then `$` and the command.
* While a command runs, its output appears under its prompt. Once there is more
  than fits, the pane is drawn as an ordinary terminal until the command
  finishes, so pagers such as `git log` with `LESS=FRX` keep every row they
  drew.
* `clear`, `reset` and `Ctrl+L` clear the earlier commands too.
* Full-screen programs such as vim stay in the history as one line when they
  exit.
* Programs that read the mouse, such as fzf behind `Ctrl+R`, stay pinned, and
  clicks reach the line they drew.
* Mouse selections copy the rows as drawn. Links in a pinned pane are not
  clickable, and copy mode follows the terminal's own order.

It works by having the shell mark its prompts (OSC 133). New zsh, fish and
non-login bash panes load a small integration for this: zsh and bash add its
hooks after the user's own startup files, and fish loads it before
`config.fish`. A shell that already marks its prompts for another terminal
still gets one header per command. The user's prompt still sees the last
command's exit status; in bash, `PIPESTATUS` from `PROMPT_COMMAND` holds only
that last status.

Other shells, bash older than 4.4 (including the 3.2 macOS ships) and shells
without marks are drawn as an ordinary terminal.



## Installing and updating

* The command is `kerdr`. Configuration, sessions, sockets, plugins and the
  `HERDR_*` variables are herdr's, so an existing setup works as it is.
  Regenerate shell completions with `kerdr completion <shell>`, and write log
  filters as `HERDR_LOG=kerdr=debug`.
* `kerdr update` is turned off, and the background check no longer offers
  herdr releases, as either would install upstream herdr over kerdr. Build from
  source, or take a release from this repository. `kerdr channel set` saves the
  channel and does nothing else.
* Releases carry on from herdr 0.9.5, the version kerdr was forked from, and
  then move on with kerdr's own changes. kerdr's version runs ahead of herdr's,
  so a plugin's `min_herdr_version` check cannot be relied on: a plugin that
  needs an API from a newer herdr can load on kerdr without it.



## Remote hosts

`kerdr --remote` and `kerdr machine add` look for `kerdr` on the remote host,
and never download herdr from herdr.dev. If the host matches this machine, the
local binary is copied across; otherwise install kerdr on it first, or point
`HERDR_REMOTE_BINARY` at a kerdr binary built for it. Windows remote hosts are
refused.



## Platforms and CI

* Windows is not built, tested or released.
* Releases are built for Linux x64 and arm64 (static) and macOS Intel and
  Apple silicon.
* CI comes from [template-rs](https://github.com/karshosphere/template-rs) and
  replaces herdr's workflows. It runs the make targets in the dev container and
  releases from `master`, working out the version from the commit messages.
* herdr's maintenance, docs contract, integration asset and UI hot path tests
  are `just` recipes outside the nextest suite, and CI does not run them.



## Contributing

herdr takes pull requests only from its maintainers and the people on an
approved list, and closes the rest automatically. kerdr has no such list:
pull requests are welcome from anyone, written by hand or by an agent. See
[CONTRIBUTING.md](CONTRIBUTING.md).
