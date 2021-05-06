![alt text][motivation]

---

Basecamp: https://3.basecamp.com/4989531/buckets/20889696/questionnaires/3479060290

Figma: https://www.figma.com/file/kMzZ2PSjAURY9ikHp5KFmf/Flavor-DB-(Brain-%2B-Sage-version)?node-id=0%3A1

JIRA: https://flavordb.atlassian.net/issues/?filter=10001

TestFlight for Friends & Family: https://testflight.apple.com/join/gyNuC43k

---
# PYTHON
## getting started
* This project uses [poetry.](https://python-poetry.org/docs/basic-usage/) [Install](https://python-poetry.org/docs/#osx-linux-bashonwindows-install-instructions)
* For managing Python versions on your local machine, we recommended [pyenv.](https://github.com/pyenv/pyenv#installation) Install: `brew install pyenv`

---
# iOS
## getting started
1. `brew install protobuf`
1. `brew install swift-protobuf`
1. install [protoc-gen-go](https://grpc.io/docs/languages/go/quickstart/)
1. `make generate` to populate the app with ingredient data
1. open `./app/xcode.xcworkspace'. (This should cause Xcode to launch.)
1. Build Xcode project `MVP1 (iOS)' on an iPhone (e.g. iPhone 12 Mini 14.4)

---
# Git LFS
## getting started
1. Install Git Large File Storage: `brew install git-lfs`
1. Enable Git LFS: `git lfs install`

For more info, see: https://git-lfs.github.com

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

# ETL
(ETL stands for “extract, transform, and load.”)

ETL is executed as a Rust binary that operates on the ebook. The book exists under the `book` subdirectory. The entrypoint is in `main.rs`. The ETL operations are implemented in `lib.rs`. (NB: Tests live alongside the code.)

| :book: | :flashlight: |
|:-:|:--|
| main.rs | the entrypoint of the executable |
| lib.rs | where most of the code and tests live |
| graph.rs | a graph data structure with implementations of max cliques |

# THEORY ETC

| | usage |
|:--|:--|
| max cliques | graph algorithm used to compute cliques |
| regex | used to extract text from strings |
| parser combinators | more sophisticated. helpful for more challenging extraction tasks |

<!---
---
| :leaves: |
|:-:|
| [rust](#rust) |
| [mac](#mac) |
| :fallen_leaf: |
-->

[mac]: #mac-and-ios-getting-started
[swift]: app/macapp/flavordb/AppDelegate.swift
[motivation]: docs/motivation.png
[cart]: https://github.com/Carthage/Carthage#adding-frameworks-to-an-application
[combine]: https://developer.apple.com/documentation/combine/receiving_and_handling_events_with_combine
