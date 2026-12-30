# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com), this project
adheres to [Semantic Versioning](https://semver.org), and the changelog is maintained
automatically by [Knope](https://knope.tech) from
[Conventional Commits](https://www.conventionalcommits.org).
## 0.3.0 (2026-12-30)

### Breaking Changes

- app mode now requires the existing zyphe-agents user authorization helper and profile instead of arbitrary GitHub App private keys.

### Features

- add offline profile diagnostics and make Git profile updates safer

### Fixes

- use GitHub App user authorization and bump to 0.2.0
- isolate App credentials from personal gh logins

## 0.2.0 (2026-10-27)

### Changed

- GitHub App authentication now acts as `iltumio` through the existing
  `zyphe-gh-auth` user authorization instead of minting installation tokens.
- Each `gh` and Git HTTPS helper call reads a refreshed and validated token from
  the separate App keyring entry without overwriting personal gh logins, and stops
  on authentication errors without
  falling back to bot or personal credentials.
- App profiles no longer require a private key. This is a breaking change:
  App mode requires the zyphe-agents profile (App `5382086`, installation
  `173056379`) and `~/.local/bin/zyphe-gh-auth`.

## 0.1.1 (2026-10-21)

### Features

- add release installer and shell installation instructions

## 0.1.0 (2026-10-20)

### Features

- migrate desktop UI from egui/eframe to gpui
