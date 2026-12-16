# Roadmap

Typisch becomes a Linux-first Typst editor with an optional self-hosted server, so a small team can read and review on any device what was written on a workstation. macOS stays supported.

1. **CI and merge gate** – every pull request is tested once, before it is merged, and reviewed by CodeRabbit.
2. **English as the default language** – English is the text in the code; every other language is an optional addition.
3. **Crates** – split the code into a shared core, the desktop app and the server.
4. **Read-only server** – a Docker image with a web interface for phones and login through an OpenID Connect provider such as Pocket ID. It shows what was synced through Git.
5. **Comments, edits and project roles** in the web interface.
6. **Drafts** – changes that were not pushed yet show up on the server too.

From step 3 on, alongside the others: packages for Linux.

The Typst compiler stays built in. Typst updates get a comparison of rendered sample documents, and the desktop app and the server show their Typst version and warn when they differ.
