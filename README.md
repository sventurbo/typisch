<p align="center">
  <img src="assets/typisch.svg" width="128" alt="Typisch logo">
</p>

<h1 align="center">Typisch</h1>

<p align="center">
  A fast, native <a href="https://typst.app">Typst</a> editor for Linux and macOS.<br>
  Write your document and watch it take shape as you type.
</p>

---

- **Live preview** with clickable links
- **Autocompletion** as in the Typst web app – functions, parameters, symbols, labels and snippets while you type, or with Ctrl+Space
- **PDF export**, ready to print or share
- **Built-in templates** for letters, CVs, reports and more
- **Symbol palette** – search the full Typst symbol table or just draw the symbol
- **Zotero sync** – keep a BibLaTeX bibliography in your project up to date with your Zotero library, a collection or a group
- **Git Sync** – pull and push your project with GitHub, GitLab or any Git server
- **English and German** – follows your system's language, or choose one in the settings
- **Fully native** – written in Rust, no browser, no account

## Get started

Requires Rust 1.95 or newer (`rustup update stable`).

```sh
cargo run --release -p typisch -- [folder-or-file]
```

On Linux, [linux/typisch.desktop](linux/typisch.desktop) is a launcher for the application menu: put the `typisch` program on your `PATH`, copy the file to `~/.local/share/applications/` and an icon named `typisch` (`typisch --export-icon typisch.png`) to `~/.local/share/icons/`.

To build the Mac app, run `sh macos/make-app.sh` and drag `dist/Typisch.app` into your Applications folder. Built this way the app is signed for your own Mac; the script's first lines describe how to make a universal, Developer ID-signed and notarised app for other Macs.

## Git Sync

Keep a project in a Git repository and sync it with two buttons, much like Git Sync in the Typst web app.

- **Linking** – in the *Git* tab of the settings, choose *Connect to repository…* and enter the address of an existing repository and a branch. A folder you already cloned with Git is linked automatically. To start from a repository, use *Clone from Git Repository…* on the start screen.
- **Pull** (arrow down, top right) brings in what others pushed. Its badge shows how many new commits are waiting; Typisch looks for them every few minutes. Your own edits stay as they are.
- **Push** (arrow up) commits the changes in the project folder with a message and your name and e-mail address, then uploads them. Its badge shows when you last pushed. If someone pushed first, Typisch asks you to pull first – it never force-pushes.
- **Conflicts** – when both sides changed the same text file, both versions' lines are kept, so check the file afterwards. Only for images and other non-text files, for files deleted on one side and edited on the other, and for files created on both sides, Typisch asks which version to keep.
- **Reset** – a pull never touches your own edits, so a folder that drifted from the repository stays that way. *Reset to Repository State…* (in the *File* menu and the *Git* tab of the settings) makes the project folder match the repository again: local changes, new files and commits that were not pushed are dropped, after a question that lists them. Files Git ignores stay. What was dropped is kept in the repository folder under `refs/typisch/backup/`.
- **Credentials** – Typisch uses your Git setup: the macOS keychain or your SSH key. For HTTPS addresses it asks for a username and access token when needed (on GitHub and GitLab, create a token instead of using your password); Git's keychain helper then remembers it.

Git Sync needs `git` 2.28 or newer. On macOS it comes with the Xcode Command Line Tools: `xcode-select --install`.

<details>
<summary>Command-line options</summary>

| Option | Purpose |
| --- | --- |
| `[folder-or-file]` | Open a project folder or `.typ` file |
| `--export-icon <icon.png> [size]` | Write the app icon as a PNG and exit |
| `--screenshot <image.png>` | Render the window to an image (for testing) |

</details>

## Code layout

The code is a Cargo workspace of crates in [crates](crates):

- [typisch-core](crates/typisch-core) – everything without a window: Typst compilation, Git Sync, saving files, templates and the interface languages.
- [typisch](crates/typisch) – the desktop app, built on the core.
- [typisch-server](crates/typisch-server) – the coming self-hosted server (see the [roadmap](ROADMAP.md)). For now it compiles a project without a window: `cargo run -p typisch-server -- compile <folder> --pdf out.pdf --png pages`.

## Continuous integration

[CI](.github/workflows/ci.yml) checks the formatting (rustfmt), lints (clippy) and tests every pull request on Linux, and on macOS when the change can affect it, with the Rust version in [rust-toolchain.toml](rust-toolchain.toml) and exactly the crate versions in `Cargo.lock`. It also checks that the oldest supported Rust (`rust-version` in `Cargo.toml`) still builds it, and checks changed dependencies for security advisories ([deny.toml](deny.toml)). Every Monday it repeats this on both systems with the newest stable Rust and all crates moved to their newest compatible versions. [Dependabot](.github/dependabot.yml) opens weekly pull requests for new crate, Rust and GitHub Actions releases.

## Versions and releases

Versions follow [SemVer](https://semver.org), still 0.x: new features and breaking changes raise the second number, fixes the third. The start screen and *About Typisch* in the settings show the version.

[release-please](.github/workflows/release.yml) reads the titles of the merged pull requests ([Conventional Commits](https://www.conventionalcommits.org)) and keeps a release pull request open with the next version and its changelog. Merging it tags `vX.Y.Z` and creates the [GitHub release](https://github.com/sventurbo/typisch/releases).

## License

Copyright © 2026 the Typisch authors

Typisch is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License, version 3, as published by the Free Software Foundation. It is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See [LICENSE](LICENSE) for the full text.

The libraries and fonts built into the app keep their own licenses.
