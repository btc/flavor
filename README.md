| :leaves: |
|:-:|
| [Python Entrypoint][py] |
| [Rust Entrypoint][etl] |
| [Swift macOS Entrypoint][swift] |
| :fallen_leaf: |

![alt text][motivation]

# Rust Getting Started

1. Install Rust https://www.rust-lang.org/tools/install
1. Clone this repo. (Anywhere you'd like.)
1. run `cargo test`

# Rust Next Steps

Right now, there is one usage of Rust. It's the ETL pipeline that transforms the e-book into rich dataset. This code lives under the `etl` subdirectory.

## etl

(ETL stands for “extract, transform, and load.”)

ETL is executed as a Rust binary that operates on the ebook. The book exists under the `book` subdirectory. The entrypoint is in `main.rs`. The ETL operations are implemented in `lib.rs`. (NB: Tests live alongside the code.)

| :book: | :flashlight: |
|:-:|:--|
| main.rs | the entrypoint of the executable |
| lib.rs | where most of the code and tests live |
| graph.rs | a graph data structure with implementations of max cliques |

# Misc Links and TODOs

- [ ] https://github.com/GoogleCloudPlatform/python-docs-samples/blob/master/endpoints/bookstore-grpc/api_config.yaml
- [ ] https://medium.com/@adiach3nko/package-management-with-go-modules-the-pragmatic-guide-c831b4eaaf31
- [ ] https://medium.com/google-cloud/deploying-docker-images-to-cloud-run-using-terraform-ee8ae4ecb72e
- [ ] https://www.terraform.io/docs/providers/google/r/container_registry.html
- [ ] GCP SQL
- [ ] scrape nutrient concentration from html image, enrich proto

[etl]: etl/src/main.rs
[py]: dataprep/scrape.py
[swift]: app/macapp/flavordb/AppDelegate.swift
[motivation]: docs/motivation.png
[cart]: https://github.com/Carthage/Carthage#adding-frameworks-to-an-application
[combine]: https://developer.apple.com/documentation/combine/receiving_and_handling_events_with_combine
