![image](https://user-images.githubusercontent.com/734339/143391997-33eed52b-acde-4e05-9a6b-23ca3ec8a58c.png)

[![Rust](https://github.com/btc/flavordb/actions/workflows/rust.yml/badge.svg)](https://github.com/btc/flavordb/actions/workflows/rust.yml)

[Xcode Cloud Usage](https://appstoreconnect.apple.com/teams/69a6de7b-0dd7-47e3-e053-5b8c7c11a4d1/access/ci/usage)

---
# RUST
## getting started
1. Install Rust https://www.rust-lang.org/tools/install
1. Clone this repo. (Anywhere you'd like.)
1. run `cargo test`

## CLion
1. Download CLion
2. Install the [Rust plugin](https://plugins.jetbrains.com/plugin/8182-rust/).

## next steps
Right now, there is one usage of Rust. It's the ETL pipeline that transforms the e-book into a rich dataset. This code lives under the `etl` subdirectory.

---
# iOS
## getting started
1. Complete the Rust setup.
1. Complete the Git LFS setup.
1. `brew install protobuf`
1. `brew install swift-protobuf`
1. `make generate` to populate the app with ingredient data
1. open `./app/xcode.xcworkspace'. (This should cause Xcode to launch.)
1. Build Xcode project `MVP1 (iOS)' on an iPhone (e.g. iPhone 12 Mini 14.4)

---
# Git LFS
## getting started
1. Install Git Large File Storage: `brew install git-lfs`
1. Enable Git LFS: `git lfs install`
1. You may need to run `git lfs pull` to get the files.

For more info, see: https://git-lfs.github.com

---
# PYTHON
## getting started
* This project uses [poetry.](https://python-poetry.org/docs/basic-usage/) [Install](https://python-poetry.org/docs/#osx-linux-bashonwindows-install-instructions)
* For managing Python versions on your local machine, we recommended [pyenv](https://github.com/pyenv/pyenv#installation). Install: `brew install pyenv`

[basecamp]: https://3.basecamp.com/4989531/buckets/20889696/questionnaires/3479060290
[figma]: https://www.figma.com/file/kMzZ2PSjAURY9ikHp5KFmf/Flavor-DB-(Brain-%2B-Sage-version)?node-id=0%3A1
[jira]: https://flavordb.atlassian.net/issues/?filter=10001
[tf]: https://testflight.apple.com/join/gyNuC43k
[banner]: docs/uspto.png
[cart]: https://github.com/Carthage/Carthage#adding-frameworks-to-an-application
[combine]: https://developer.apple.com/documentation/combine/receiving_and_handling_events_with_combine

